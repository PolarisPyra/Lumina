=== FUN_1400e8410 1400e8410

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400e8410(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  code *pcVar4;
  char cVar5;
  int iVar6;
  uint uVar7;
  undefined8 uVar8;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 local_40;
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  iVar6 = OnCreate();
  if (iVar6 != -1) {
    if (param_1 == 0) {
      local_38 = 1;
      FUN_14012f138(0,0x14,&local_38,4);
      local_38 = 0x1f1f1f;
      FUN_14012f138(0,0x23,&local_38,4);
      uVar8 = 0;
    }
    else {
      iVar6 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
      DAT_1403f26d4 = (iVar6 + 0x5fU) / 0x60;
      local_38 = 1;
      FUN_14012f138(*(undefined8 *)(param_1 + 0x40),0x14,&local_38,4);
      local_38 = 0x1f1f1f;
      FUN_14012f138(*(undefined8 *)(param_1 + 0x40),0x23,&local_38,4);
      uVar8 = *(undefined8 *)(param_1 + 0x40);
    }
    uVar7 = GetDpiForWindow(uVar8);
    *(float *)(param_1 + 0x9ec8) = (float)((double)uVar7 / _DAT_140398700);
    if (DAT_1404066e8 == 0) {
      *(undefined4 *)(param_1 + 0x5dc) = 1;
    }
    plVar2 = (longlong *)(param_1 + 0x6f0);
    iVar6 = (**(code **)(*plVar2 + 0x640))(plVar2,param_1,0x50402808,0xe806);
    if (iVar6 != 0) {
      pcVar4 = *(code **)(*plVar2 + 0x3c8);
      uVar7 = (**(code **)(*plVar2 + 0x380))(plVar2);
      (*pcVar4)(plVar2,uVar7 | 0x34);
      DAT_1403f0970 = 0;
      DAT_140404438 = 1;
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x146,0x146,0,0);
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x80,0x80,0,0);
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x7f,0x7f,0,0);
      local_40 = 0;
      local_48 = 0;
      FUN_140107e74(0x138,0x138,0,0);
      cVar5 = FUN_1400e8ad0(param_1);
      if (cVar5 != '\0') {
        lVar3 = param_1 + 0x67f0;
        iVar6 = FUN_140174668(lVar3,param_1,0x50008200,0xe801);
        if (iVar6 != 0) {
          local_30 = 0;
          local_2c = 0x155;
          local_28 = 0x81;
          local_24 = 0x14a;
          FUN_140175b9c(lVar3,&local_30,4);
          FUN_140176218(lVar3,0,(int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987dc));
          FUN_140176218(lVar3,1,(int)(*(float *)(param_1 + 0x9ec8) * DAT_1403987c4));
          FUN_140176218(lVar3,2,(int)(*(float *)(param_1 + 0x9ec8) * DAT_1403987c4));
          FUN_140176218(lVar3,3,(int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987c0));
          iVar6 = (int)(*(float *)(param_1 + 0x9ec8) + *(float *)(param_1 + 0x9ec8));
          *(int *)(param_1 + 0x69c0) = iVar6;
          *(int *)(param_1 + 0x69c4) = iVar6;
          cVar5 = FUN_1400e9370(param_1);
          if (cVar5 != '\0') {
            FUN_1401861cc(param_1 + 0x1f0,0,0xe828,0xe83b);
            (**(code **)(*plVar2 + 0x3d8))(plVar2,0xf000);
            FUN_14016f840(param_1,0xf000);
            FUN_14016f81c(param_1,plVar2,0,0);
            FUN_14016f81c(param_1,param_1 + 0x2e00,0,0);
            FUN_14016f828(param_1,param_1 + 0x1ab0,param_1 + 0x2e00);
            FUN_14016f81c(param_1,param_1 + 0x54a0,0,0);
            FUN_14016f828(param_1,param_1 + 0x4150,param_1 + 0x54a0);
            FUN_14016f81c(param_1,param_1 + 0x6d90,0,0);
            FUN_14016f81c(param_1,param_1 + 0x7450,0,0);
            FUN_14016f81c(param_1,param_1 + 0x7d20,0,0);
            FUN_14016f81c(param_1,param_1 + 0x8550,0,0);
            FUN_140185194(0x80,0);
            uVar8 = FUN_14016f834(param_1,0xf000);
            uVar8 = FUN_1400c0ae0(uVar8,&local_38,0x7d);
            local_48 = 0;
            FUN_140180c84(param_1 + 0x380,1,0x7e,uVar8);
            *(undefined4 *)(param_1 + 0x20c) = 0xe800;
            *(undefined4 *)(param_1 + 0x22c) = 0;
            LOCK();
            piVar1 = (int *)(CONCAT44(uStack_34,local_38) + -8);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 < 2) {
              (**(code **)(**(longlong **)(CONCAT44(uStack_34,local_38) + -0x18) + 8))();
            }
            DAT_1404024e0 = 1;
            return 0;
          }
        }
      }
    }
  }
  return 0xffffffff;
}


=== FUN_1400e1640 1400e1640

undefined8 FUN_1400e1640(longlong param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined4 uVar8;
  float fVar9;
  undefined8 extraout_XMM0_Qa;
  longlong local_res18;
  longlong local_res20;
  
  if (((param_2 == 0x8007) || (param_2 == 0x80fc)) && (DAT_1404067e9 != '\0')) {
    FUN_1400d1a40();
    FUN_14000b6b0(&DAT_1404067d8,6);
  }
  else {
    lVar3 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x48);
    lVar6 = 0;
    if (*(int *)(lVar3 + -0x10) == 0) {
      puVar4 = (undefined8 *)FUN_1400c0ae0(lVar3,&local_res20,0x20e);
      uVar7 = *puVar4;
      puVar4 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa,&local_res18,0x20d);
      FUN_1400c0360(&DAT_140406500,*puVar4,uVar7,0,0,1,0,L"{2C5E29DA-E20F-4E21-AC44-61FC29AEFB6A}");
      LOCK();
      piVar1 = (int *)(local_res18 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_res18 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(local_res20 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_res20 + -0x18) + 8))();
      }
    }
    if (param_2 == 0x803f) {
      FUN_1400d1a40();
      uVar7 = *(undefined8 *)(param_1 + 0xe8);
      uVar8 = 0;
      fVar9 = DAT_140398620;
    }
    else {
      uVar7 = *(undefined8 *)(param_1 + 0xe8);
      if (param_2 == 0x80fc) {
        fVar9 = (float)DAT_1404066e0 / DAT_1403987cc;
      }
      else {
        fVar9 = DAT_140398620;
      }
      uVar8 = *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28);
    }
    FUN_1400d18f0(uVar7,uVar8,fVar9);
    plVar5 = (longlong *)FUN_14010423c();
    if (plVar5 != (longlong *)0x0) {
      lVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    }
    (**(code **)(*(longlong *)(lVar6 + 0x7450) + 0x740))();
  }
  return 1;
}


=== FUN_1400ea200 1400ea200

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ea200(void)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  int iVar3;
  longlong *plVar4;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  undefined8 *puStack_40;
  undefined8 local_38;
  undefined8 uStack_30;
  undefined8 local_28;
  undefined8 uStack_20;
  undefined8 local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_48 = 0;
  puStack_40 = (undefined8 *)0x0;
  local_38 = 0;
  uStack_30 = 0;
  local_28 = 0;
  uStack_20 = 0;
  local_18 = 0;
  CObList::CObList((CObList *)&local_48,10);
  iVar3 = FUN_14010b0d0(0x80fd,&local_48);
  plVar4 = (longlong *)0x0;
  puVar2 = puStack_40;
  if (0 < iVar3) {
    do {
      plVar4 = (longlong *)0x0;
      if (puVar2 == (undefined8 *)0x0) break;
      puVar1 = puVar2 + 2;
      puVar2 = (undefined8 *)*puVar2;
      plVar4 = (longlong *)FUN_1401338c4(&PTR_s_CMargreteToolbarSliderButton_1403f2dd0,*puVar1);
    } while ((plVar4 == (longlong *)0x0) || (*(char *)((longlong)plVar4 + 0xb9) == '\0'));
  }
  FUN_140145c2c(&local_48);
  if (plVar4 == (longlong *)0x0) {
    DAT_1404066e0 = 0x7fffffff;
  }
  else {
    DAT_1404066e0 = (**(code **)(*plVar4 + 0x1d0))(plVar4);
  }
  return;
}


=== FUN_1400bcd00 1400bcd00

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined * FUN_1400bcd00(void)

{
  int iVar1;
  
  FUN_140168c88(&DAT_140406500,1);
  _DAT_140406500 = CMargreteApp::vftable;
  DAT_1404066c8 = 0x8019;
  DAT_1404066cc = 0x8016;
  _DAT_1404066d0 = 0xf0;
  _DAT_1404066d8 = 1;
  _DAT_1404066dc = 0;
  DAT_1404066e0 = 10;
  FUN_1400bd0d0(&DAT_1404066e8);
  FUN_1400bd0d0(&DAT_140406748);
  _DAT_1404067a8 = 0x101010101010101;
  _DAT_1404067b0 = 0x1010101;
  _DAT_1404067b4 = 0x101;
  DAT_1404067b8 = 0;
  DAT_1404067c0 = 0;
  DAT_1404067c8 = 0;
  _DAT_1404067d0 = 0xfffffff9;
  _DAT_1404067d8 = 0;
  _DAT_1404067e0 = 0;
  _DAT_1404067e8 = 0;
  _DAT_1404067f0 = 0;
  DAT_1404067f8 = 0;
  DAT_140406800 = 0;
  uRam0000000140406808 = 0;
  _DAT_140406810 = 0;
  DAT_140406818 = 0;
  _DAT_140406820 = 0;
  _DAT_140406828 = 0;
  _DAT_14040682c = 0x3f800000;
  DAT_140406830 = 0;
  DAT_140406838 = 0;
  DAT_140406840 = 0;
  uRam0000000140406848 = 0;
  DAT_140406850 = 0;
  uRam0000000140406860 = 0;
  _DAT_140406868 = 0;
  DAT_140406870 = 7;
  DAT_140406858 = 0;
  DAT_140406878 = 0;
  iVar1 = BASS_Init(0xffffffff,0xac44,2,0,0);
  _DAT_1404067e8 = CONCAT11(DAT_1404067e9,iVar1 != 0);
  if (DAT_140406878 != 0) {
    timeKillEvent(DAT_140406878);
  }
  if (DAT_140406761 != '\0') {
    timeBeginPeriod(1);
  }
  uRam0000000140406888 = 0;
  DAT_140406890 = 0;
  DAT_140406898 = 7;
  DAT_140406880 = 0;
  uRam00000001404068a8 = 0;
  _DAT_1404068b0 = 0;
  _DAT_1404068b8 = 7;
  _DAT_1404068a0 = 0;
  uRam00000001404068c8 = 0;
  DAT_1404068d0 = 0;
  DAT_1404068d8 = 7;
  DAT_1404068c0 = 0;
  DAT_1404068e0 = 0;
  _DAT_1404068e8 = CMenu::vftable;
  DAT_1404068f0 = 0;
  DAT_1404068f8 = 0;
  DAT_140406900 = 0;
  DAT_1404068f8 = FUN_1400f3188(0x98);
  *(longlong *)DAT_1404068f8 = DAT_1404068f8;
  *(longlong *)(DAT_1404068f8 + 8) = DAT_1404068f8;
  *(longlong *)(DAT_1404068f8 + 0x10) = DAT_1404068f8;
  *(undefined2 *)(DAT_1404068f8 + 0x18) = 0x101;
  DAT_140406908 = 0;
  DAT_140406910 = 0;
  uRam0000000140406918 = 0;
  _DAT_140406938 = 0;
  uRam0000000140406940 = 0;
  _DAT_140406948 = 0;
  uRam0000000140406950 = 0;
  _DAT_140406958 = 0;
  uRam0000000140406960 = 0;
  _DAT_140406928 = 0;
  _DAT_140406930 = 0;
  _DAT_140406968 = 0xffffffff;
  _DAT_140406920 = 2;
  DAT_14040696c = 0;
  DAT_140406970 = 0;
  DAT_140406978 = 0;
  DAT_140406970 = FUN_1400f3188(0x40);
  *(longlong *)DAT_140406970 = DAT_140406970;
  *(longlong *)(DAT_140406970 + 8) = DAT_140406970;
  _DAT_140406980 = 0;
  DAT_140406988 = 0;
  _DAT_140406990 = 0;
  DAT_140406988 = FUN_1400f3188(0x70);
  *(longlong *)DAT_140406988 = DAT_140406988;
  *(longlong *)(DAT_140406988 + 8) = DAT_140406988;
  _DAT_140406998 = 0;
  _DAT_1404069a0 = 0;
  uRam00000001404069a8 = 0;
  _DAT_1404069b0 = 7;
  _DAT_1404069b8 = 8;
  _DAT_140406980 = 0x3f800000;
  FUN_1400b3380(&DAT_140406998,0x10,DAT_140406988);
  _DAT_1404069c0 = 1;
  _DAT_1404069c8 = 0;
  _DAT_1404069d0 = 0;
  _DAT_1404069d8 = 0;
  _DAT_1404069e0 = 0;
  _DAT_1404069e8 = 0;
  _DAT_1404069e0 = FUN_1400f3188(0x30);
  *(longlong *)_DAT_1404069e0 = _DAT_1404069e0;
  *(longlong *)(_DAT_1404069e0 + 8) = _DAT_1404069e0;
  *(longlong *)(_DAT_1404069e0 + 0x10) = _DAT_1404069e0;
  *(undefined2 *)(_DAT_1404069e0 + 0x18) = 0x101;
  DAT_1404069f0 = 0;
  DAT_1404069f8 = 0;
  DAT_1404069f0 = FUN_1400f3188(0x48);
  *(longlong *)DAT_1404069f0 = DAT_1404069f0;
  *(longlong *)(DAT_1404069f0 + 8) = DAT_1404069f0;
  *(longlong *)(DAT_1404069f0 + 0x10) = DAT_1404069f0;
  *(undefined2 *)(DAT_1404069f0 + 0x18) = 0x101;
  FUN_14016be54(&DAT_140406500,L"inonote.margrete.1.0.0.0");
  _DAT_14040664c = 0x3f;
  return &DAT_140406500;
}



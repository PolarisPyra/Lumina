=== FUN_14005a2c0 14005a2c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14005a2c0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  uint uVar2;
  undefined8 uVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  undefined1 auStack_288 [32];
  undefined1 local_268 [16];
  undefined1 local_258 [40];
  undefined4 local_230 [2];
  undefined8 local_228;
  undefined1 local_220 [16];
  undefined1 local_210 [8];
  undefined1 local_208 [224];
  undefined8 local_128;
  undefined1 local_120 [24];
  undefined1 local_108 [224];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_288;
  if ((param_2 == (longlong *)0x0) || (*(longlong *)(param_1 + 8) == 0)) {
    uVar3 = 0;
  }
  else {
    lVar4 = (longlong)*(int *)(*param_2 + 4);
    uVar2 = 4;
    if (*(longlong *)(lVar4 + 0x48 + (longlong)param_2) != 0) {
      uVar2 = 0;
    }
    *(uint *)(lVar4 + 0x10 + (longlong)param_2) = uVar2;
    if ((*(uint *)(lVar4 + 0x14 + (longlong)param_2) & uVar2) != 0) {
      uVar3 = FUN_140038c40(local_268,1);
      FUN_140038a90(local_258,"ios_base::badbit set",uVar3);
                    /* WARNING: Subroutine does not return */
      FUN_14029eaf4(local_258,&DAT_1403ea6f8);
    }
    FUN_1402d2e00(&local_228,0,0x100);
    FUN_140031820(local_220);
    local_228 = 0x4358474d;
    local_230[0] = 4;
    FUN_14005c240(local_210,local_230,4);
    local_228 = CONCAT44(local_228._4_4_ + 4,(undefined4)local_228);
    FUN_14005a4e0(param_1,&local_228);
    FUN_14005ba50(param_1,&local_228);
    FUN_1402d2e00(&local_128,0,0x100);
    FUN_140031820(local_120);
    local_128 = 0x32746164;
    plVar1 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x330);
    for (plVar6 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x328); plVar6 != plVar1;
        plVar6 = plVar6 + 2) {
      FUN_14005c150(plVar6,&local_128);
      plVar5 = (longlong *)(*plVar6 + 0x58);
      if (*plVar5 != *(longlong *)(*plVar6 + 0x60)) {
        FUN_14004af90(plVar5,FUN_14005c150,&local_128);
      }
    }
    FUN_14005c240(local_210,&local_128,8);
    local_228._4_4_ = local_228._4_4_ + 8;
    FUN_14005c3e0(local_210,local_108);
    local_228 = CONCAT44(local_228._4_4_ + local_128._4_4_,(undefined4)local_228);
    FUN_14002ff40(local_120);
    FUN_14005c240(param_2 + 2,&local_228,8);
    FUN_14005c3e0(param_2 + 2,local_208);
    FUN_14002ff40(local_220);
    uVar3 = 1;
  }
  return uVar3;
}


=== FUN_14005ba50 14005ba50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14005ba50(longlong param_1,longlong param_2)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined8 ****ppppuVar5;
  undefined8 ****ppppuVar6;
  short sVar7;
  longlong *plVar8;
  longlong lVar9;
  uint uVar10;
  undefined1 *puVar11;
  uint uVar12;
  undefined4 uVar13;
  undefined1 auStack_1e8 [32];
  undefined1 *local_1c8;
  undefined8 ****local_1c0;
  undefined8 ****local_1b8;
  undefined8 uStack_1b0;
  longlong local_1a8;
  ulonglong local_1a0;
  longlong local_198;
  undefined1 local_190 [32];
  undefined4 local_170;
  undefined4 local_16c;
  undefined4 local_168;
  undefined8 local_160;
  undefined4 local_158;
  int local_154;
  undefined4 local_148;
  int iStack_144;
  undefined1 local_140 [16];
  undefined1 local_130 [8];
  undefined1 local_128 [224];
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_1e8;
  uVar12 = 0;
  local_170 = 0;
  local_198 = param_2;
  local_160 = param_1;
  FUN_1402d2e00(&local_148,0,0x100);
  FUN_140031820(local_140);
  local_148 = 0x746e7665;
  iStack_144 = 0;
  plVar2 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x3a8);
  for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x3a0); plVar8 != plVar2;
      plVar8 = plVar8 + 2) {
    local_168 = 0x6d6b626d;
    FUN_14005c240(local_130,&local_168,4);
    iStack_144 = iStack_144 + 4;
    iVar1 = *(int *)(*plVar8 + 0x20);
    if (iVar1 + 0x8000U < 0x10000) {
      local_16c = CONCAT22((short)iVar1,1);
      FUN_14005c240(local_130,&local_16c,4);
      iStack_144 = iStack_144 + 4;
    }
    else {
      local_158 = 2;
      local_154 = iVar1;
      FUN_14005c240(local_130,&local_158,8);
      iStack_144 = iStack_144 + 8;
    }
    local_170 = 0;
    FUN_14005c240(local_130,&local_170,4);
    iStack_144 = iStack_144 + 4;
  }
  lVar9 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x3d8);
  lVar3 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x3e0);
  if (lVar9 != lVar3) {
    puVar11 = (undefined1 *)(lVar9 + 0x3a);
    do {
      local_168 = 0x6b726d62;
      FUN_14005c240(local_130,&local_168,4);
      iStack_144 = iStack_144 + 4;
      uVar10 = (uint)CONCAT21(CONCAT11(puVar11[-2],puVar11[-1]),*puVar11);
      uStack_1b0 = 0;
      local_1a8 = 0;
      local_1a0 = 7;
      local_1b8 = (undefined8 ****)0x0;
      local_170 = uVar12 | 4;
      while( true ) {
        sVar7 = 0x30;
        if (9 < (uVar10 & 0xf)) {
          sVar7 = 0x37;
        }
        FUN_1400027d0(&local_1b8,sVar7 + (short)(uVar10 & 0xf));
        if (uVar10 < 0x10) break;
        uVar10 = uVar10 >> 4;
      }
      ppppuVar5 = &local_1b8;
      if (7 < local_1a0) {
        ppppuVar5 = local_1b8;
      }
      ppppuVar6 = &local_1b8;
      if (7 < local_1a0) {
        ppppuVar6 = local_1b8;
      }
      FUN_1400f11e0(ppppuVar6,(longlong)ppppuVar5 + local_1a8 * 2);
      uVar12 = 1;
      uVar4 = FUN_140004050(lVar9,local_190);
      local_1c8 = puVar11 + -0x22;
      local_1c0 = &local_1b8;
      FUN_14005c7b0(local_1c8,&local_148,uVar4,puVar11 + -0x2a);
      FUN_140002a40(local_190);
      FUN_140002a40(&local_1b8);
      lVar9 = lVar9 + 0x40;
      puVar11 = puVar11 + 0x40;
    } while (lVar9 != lVar3);
    param_2 = local_198;
    param_1 = local_160;
  }
  plVar2 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x3c0);
  for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x3b8); plVar8 != plVar2;
      plVar8 = plVar8 + 2) {
    local_168 = 0x676d6972;
    FUN_14005c240(local_130,&local_168,4);
    iStack_144 = iStack_144 + 4;
    lVar9 = *plVar8;
    iVar1 = *(int *)(lVar9 + 0x20);
    if (iVar1 + 0x8000U < 0x10000) {
      local_170 = CONCAT22((short)iVar1,1);
      FUN_14005c240(local_130,&local_170,4);
      iStack_144 = iStack_144 + 4;
    }
    else {
      local_158 = 2;
      local_154 = iVar1;
      FUN_14005c240(local_130,&local_158,8);
      iStack_144 = iStack_144 + 8;
    }
    iVar1 = *(int *)(lVar9 + 0x24);
    if (iVar1 + 0x8000U < 0x10000) {
      local_16c = CONCAT22((short)iVar1,1);
      uVar13 = FUN_14005c240(local_130,&local_16c,4);
      iStack_144 = iStack_144 + 4;
    }
    else {
      local_160 = CONCAT44(iVar1,2);
      uVar13 = FUN_14005c240(local_130,&local_160,8);
      iStack_144 = iStack_144 + 8;
    }
    FUN_14005cc10(uVar13,&local_148,lVar9 + 0x28);
  }
  plVar2 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x378);
  for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x370); plVar8 != plVar2;
      plVar8 = plVar8 + 2) {
    if (-1 < *(int *)(*plVar8 + 0x20)) {
      local_168 = 0x74616562;
      FUN_14005c240(local_130,&local_168,4);
      iStack_144 = iStack_144 + 4;
      lVar9 = *plVar8;
      local_1c8 = (undefined1 *)(lVar9 + 0x28);
      FUN_14005c950(local_1c8,&local_148,lVar9 + 0x20,lVar9 + 0x24);
    }
  }
  plVar2 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x360);
  for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x358); plVar8 != plVar2;
      plVar8 = plVar8 + 2) {
    local_158 = 0x206d7062;
    FUN_14005c240(local_130,&local_158,4);
    iStack_144 = iStack_144 + 4;
    lVar9 = *plVar8;
    iVar1 = *(int *)(lVar9 + 0x20);
    if (iVar1 + 0x8000U < 0x10000) {
      local_170 = CONCAT22((short)iVar1,1);
      FUN_14005c240(local_130,&local_170,4);
      iStack_144 = iStack_144 + 4;
    }
    else {
      local_160 = CONCAT44(iVar1,2);
      FUN_14005c240(local_130,&local_160,8);
      iStack_144 = iStack_144 + 8;
    }
    local_16c = 3;
    FUN_14005c240(local_130,&local_16c,4);
    iStack_144 = iStack_144 + 4;
    FUN_14005c240(local_130,lVar9 + 0x28,8);
    iStack_144 = iStack_144 + 8;
    local_168 = 0;
    FUN_14005c240(local_130,&local_168,4);
    iStack_144 = iStack_144 + 4;
  }
  plVar2 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x348);
  for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x340); plVar8 != plVar2;
      plVar8 = plVar8 + 2) {
    local_158 = 0x206c6974;
    FUN_14005c240(local_130,&local_158,4);
    iStack_144 = iStack_144 + 4;
    lVar9 = *plVar8;
    local_1c8 = (undefined1 *)(lVar9 + 0x28);
    FUN_14005cac0(local_1c8,&local_148,lVar9 + 0x24,lVar9 + 0x20);
  }
  plVar2 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x390);
  for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x388); plVar8 != plVar2;
      plVar8 = plVar8 + 2) {
    local_158 = 0x646f6d73;
    FUN_14005c240(local_130,&local_158,4);
    iStack_144 = iStack_144 + 4;
    lVar9 = *plVar8;
    iVar1 = *(int *)(lVar9 + 0x20);
    if (iVar1 + 0x8000U < 0x10000) {
      local_168 = CONCAT22((short)iVar1,1);
      FUN_14005c240(local_130,&local_168,4);
      iStack_144 = iStack_144 + 4;
    }
    else {
      local_160 = CONCAT44(iVar1,2);
      FUN_14005c240(local_130,&local_160,8);
      iStack_144 = iStack_144 + 8;
    }
    local_170 = 3;
    FUN_14005c240(local_130,&local_170,4);
    iStack_144 = iStack_144 + 4;
    FUN_14005c240(local_130,lVar9 + 0x28,8);
    iStack_144 = iStack_144 + 8;
    local_16c = 0;
    FUN_14005c240(local_130,&local_16c,4);
    iStack_144 = iStack_144 + 4;
  }
  FUN_14005c240(param_2 + 0x18,&local_148,8);
  *(int *)(param_2 + 4) = *(int *)(param_2 + 4) + 8;
  FUN_14005c3e0(param_2 + 0x18,local_128);
  *(int *)(param_2 + 4) = *(int *)(param_2 + 4) + iStack_144;
  FUN_14002ff40(local_140);
  return;
}


=== FUN_140060b10 140060b10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined1 FUN_140060b10(longlong param_1,undefined8 *param_2,undefined1 param_3)

{
  int *piVar1;
  longlong *plVar2;
  code *pcVar3;
  longlong lVar4;
  undefined1 uVar5;
  char cVar6;
  int iVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  longlong *plVar10;
  undefined4 uVar11;
  undefined2 uVar12;
  undefined1 auStack_118 [32];
  undefined8 *local_f8;
  undefined1 local_f0 [32];
  undefined1 local_d0 [40];
  undefined1 local_a8 [16];
  undefined1 local_98 [40];
  longlong *local_70;
  undefined1 local_60 [24];
  undefined8 local_48;
  undefined8 uStack_40;
  undefined4 local_38;
  char local_34;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  *(undefined2 *)(param_1 + 0x28) = 0;
  local_38 = 0;
  local_34 = '\0';
  local_f8 = param_2;
  FUN_140062c20(*(undefined8 *)(param_1 + 8),&local_38,5);
  plVar10 = *(longlong **)(param_1 + 8);
  if (((*(int *)((longlong)*(int *)(*plVar10 + 4) + 0x10 + (longlong)plVar10) == 0) &&
      ((char)local_38 == 'M')) && (local_38._1_1_ == 'G')) {
    if (local_38._2_1_ == 'C') {
      if ((local_38._3_1_ == 'F') && (local_34 == '0')) {
        uVar8 = FUN_140031760(plVar10,local_f0);
        uVar8 = FUN_1400037b0(local_d0,uVar8);
        puVar9 = (undefined8 *)FUN_14005ce50(local_a8,uVar8);
        pcVar3 = *(code **)*puVar9;
        if (param_2[1] != 0) {
          LOCK();
          piVar1 = (int *)(param_2[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_48 = *param_2;
        uStack_40 = param_2[1];
        uVar5 = (*pcVar3)(puVar9,&local_48,param_3);
        FUN_1400201d0(local_60);
        if (local_70 != (longlong *)0x0) {
          LOCK();
          plVar10 = local_70 + 1;
          lVar4 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*local_70)(local_70);
            LOCK();
            piVar1 = (int *)((longlong)local_70 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*local_70 + 8))(local_70);
            }
          }
        }
        FUN_140002a40(local_98);
        plVar10 = (longlong *)param_2[1];
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar10 + 1;
          lVar4 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plVar10)(plVar10);
            LOCK();
            piVar1 = (int *)((longlong)plVar10 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        return uVar5;
      }
    }
    else if ((local_38._2_1_ == 'X') && (local_38._3_1_ == 'C')) {
      FUN_140007970(param_1 + 0x10,param_2);
      uVar8 = 0;
      plVar10 = *(longlong **)(param_1 + 8);
      uVar11 = 0;
      do {
        FUN_140062a20(plVar10,uVar11,uVar8);
LAB_140060cc0:
        FUN_140062c20(*(undefined8 *)(param_1 + 8),&local_48,8);
        plVar10 = *(longlong **)(param_1 + 8);
        if ((*(int *)((longlong)*(int *)(*plVar10 + 4) + 0x10 + (longlong)plVar10) != 0) ||
           (plVar10[1] != 8)) {
          FUN_14004a460(*(undefined8 *)(param_1 + 0x10));
          FUN_140048ee0(*(undefined8 *)(param_1 + 0x10));
          FUN_1400489b0(*(undefined8 *)(param_1 + 0x10));
          (*(code *)**(undefined8 **)(*(longlong *)(param_1 + 0x10) + 0x3d0))();
          plVar10 = (longlong *)param_2[1];
          if (plVar10 != (longlong *)0x0) {
            LOCK();
            plVar2 = plVar10 + 1;
            lVar4 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar10)(plVar10);
              LOCK();
              piVar1 = (int *)((longlong)plVar10 + 0xc);
              iVar7 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar7 == 1) {
                (**(code **)(*plVar10 + 8))(plVar10);
              }
            }
          }
          return 1;
        }
        iVar7 = (int)local_48;
        if (iVar7 == 0x32746164) {
          uVar12 = *(undefined2 *)(param_1 + 0x28);
LAB_140060d54:
          cVar6 = FUN_140062390(param_1,&local_48,uVar12);
LAB_140060d60:
          if (cVar6 == '\0') break;
          goto LAB_140060cc0;
        }
        if (iVar7 == 0x4358474d) {
          FUN_140062c20(plVar10,param_1 + 0x28,4);
          plVar10 = *(longlong **)(param_1 + 8);
          if (((*(int *)((longlong)*(int *)(*plVar10 + 4) + 0x10 + (longlong)plVar10) != 0) ||
              (plVar10[1] != 4)) || (3 < (ushort)(*(short *)(param_1 + 0x28) - 1U))) break;
          *(undefined4 *)(*(longlong *)(param_1 + 0x10) + 8) = 1;
          goto LAB_140060cc0;
        }
        if (iVar7 == 0x61746164) {
          uVar12 = 1;
          goto LAB_140060d54;
        }
        if (iVar7 == 0x6174656d) {
          cVar6 = FUN_140060ef0(param_1,&local_48);
          goto LAB_140060d60;
        }
        if (iVar7 == 0x746e7665) {
          cVar6 = FUN_140061970(param_1,&local_48);
          goto LAB_140060d60;
        }
        uVar8 = 1;
        uVar11 = local_48._4_4_;
      } while( true );
    }
  }
  plVar10 = (longlong *)param_2[1];
  if (plVar10 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar10 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar10)(plVar10);
      LOCK();
      piVar1 = (int *)((longlong)plVar10 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar10 + 8))(plVar10);
      }
    }
  }
  return 0;
}



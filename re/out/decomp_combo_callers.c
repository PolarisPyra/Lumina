=== CMFCToolBarComboBoxButton::SelectItemAll <- FUN_1400bf260 1400bf260

void FUN_1400bf260(void)

{
  CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
  CMFCToolBarComboBoxButton::SelectItemAll(0x802e,(longlong)DAT_1404066d4);
  return;
}


=== CMFCToolBarComboBoxButton::SelectItemAll <- FUN_1400c3680 1400c3680

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c3680(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  uchar auVar4 [8];
  HRESULT HVar5;
  undefined8 uVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  longlong lVar10;
  undefined4 uVar11;
  undefined1 auStack_98 [32];
  uchar local_78 [8];
  uchar auStack_70 [8];
  GUID local_68;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_38;
  longlong *plStack_30;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  uVar6 = FUN_140162b48();
  if ((int)uVar6 != 0) {
    local_78[0] = '\0';
    local_78[1] = '\0';
    local_78[2] = '\0';
    local_78[3] = '\0';
    local_78[4] = '\0';
    local_78[5] = '\0';
    local_78[6] = '\0';
    local_78[7] = '\0';
    auStack_70[0] = '\0';
    auStack_70[1] = '\0';
    auStack_70[2] = '\0';
    auStack_70[3] = '\0';
    auStack_70[4] = '\0';
    auStack_70[5] = '\0';
    auStack_70[6] = '\0';
    auStack_70[7] = '\0';
    HVar5 = CoCreateGuid(&local_68);
    if (HVar5 == 0) {
      local_78[1] = local_68.Data1._2_1_;
      local_78[0] = local_68.Data1._3_1_;
      local_78[2] = local_68.Data1._1_1_;
      local_78[3] = (undefined1)local_68.Data1;
      local_78[4] = local_68.Data2._1_1_;
      local_78[5] = (undefined1)local_68.Data2;
      local_78[6] = local_68.Data3._1_1_;
      local_78[7] = (undefined1)local_68.Data3;
      auStack_70[0] = local_68.Data4[0];
      auStack_70[1] = local_68.Data4[1];
      auStack_70[2] = local_68.Data4[2];
      auStack_70[3] = local_68.Data4[3];
      auStack_70[4] = local_68.Data4[4];
      auStack_70[5] = local_68.Data4[5];
      auStack_70[6] = local_68.Data4[6];
      auStack_70[7] = local_68.Data4[7];
    }
    uVar6 = FUN_140004050(local_78,&local_58);
    uVar6 = FUN_140007b30(&local_38,&DAT_1403933b0,uVar6);
    FUN_140003010(*(longlong *)(param_1 + 0x180) + 0x100,uVar6);
    FUN_140002a40(&local_38);
    uVar11 = FUN_140002a40(&local_58);
    plVar7 = (longlong *)FUN_1400c0ae0(uVar11,local_78,0x15f);
    lVar10 = -1;
    do {
      lVar10 = lVar10 + 1;
    } while (*(short *)(*plVar7 + lVar10 * 2) != 0);
    FUN_14000cf80(*(longlong *)(param_1 + 0x180) + 0x10);
    LOCK();
    piVar1 = (int *)((longlong)local_78 + -8);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 < 2) {
      (**(code **)(**(longlong **)((longlong)local_78 + -0x18) + 8))();
    }
    puVar8 = (undefined8 *)(*(longlong *)(param_1 + 0x180) + 0x90);
    if ((undefined8 **)puVar8 != &DAT_140406708) {
      puVar9 = &DAT_140406708;
      if (7 < DAT_140406720) {
        puVar9 = DAT_140406708;
      }
      FUN_14000cf80(puVar8,puVar9,DAT_140406718);
    }
    *(undefined4 *)(*(longlong *)(param_1 + 0x180) + 4) = 1;
    local_78 = (uchar  [8])FUN_1400f3188(0x40);
    if (local_78 == (uchar  [8])0x0) {
      plStack_30 = (longlong *)0x0;
    }
    else {
      *(longlong *)local_78 = 0;
      *(longlong *)((longlong)local_78 + 8) = 0;
      *(undefined4 *)((longlong)local_78 + 8) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *(undefined ***)local_78 = std::_Ref_count_obj2<ChuniChartEventBeatChange>::vftable;
      *(longlong *)((longlong)local_78 + 0x10) = 0;
      *(longlong *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      *(undefined4 *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(undefined ***)((longlong)local_78 + 0x10) = ChuniChartEventBeatChange::vftable;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(undefined4 *)((longlong)local_78 + 0x38) = 1;
      plStack_30 = (longlong *)local_78;
    }
    local_38 = plStack_30 + 2;
    lVar10 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar10 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)(plStack_30 + 3) = *(undefined4 *)(lVar10 + 0x418);
    *(undefined4 *)(plStack_30 + 6) = 0;
    *(undefined4 *)((longlong)plStack_30 + 0x34) = 4;
    *(undefined4 *)(plStack_30 + 7) = 4;
    FUN_140048540(*(undefined8 *)(param_1 + 0x180),&local_38);
    local_78 = (uchar  [8])FUN_1400f3188(0x40);
    if (local_78 == (uchar  [8])0x0) {
      plStack_50 = (longlong *)0x0;
    }
    else {
      *(longlong *)local_78 = 0;
      *(longlong *)((longlong)local_78 + 8) = 0;
      *(undefined4 *)((longlong)local_78 + 8) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *(undefined ***)local_78 = std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
      *(longlong *)((longlong)local_78 + 0x10) = 0;
      *(longlong *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      *(undefined4 *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(undefined ***)((longlong)local_78 + 0x10) = ChuniChartEventBPMChange::vftable;
      *(undefined4 *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      plStack_50 = (longlong *)local_78;
    }
    local_58 = plStack_50 + 2;
    lVar10 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar10 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)(plStack_50 + 3) = *(undefined4 *)(lVar10 + 0x418);
    *(undefined4 *)(plStack_50 + 6) = 0;
    plStack_50[7] = 0x405e000000000000;
    FUN_140048430(*(undefined8 *)(param_1 + 0x180),&local_58);
    local_78 = (uchar  [8])FUN_1400f3188(0x40);
    if (local_78 == (uchar  [8])0x0) {
      local_68.Data4[0] = '\0';
      local_68.Data4[1] = '\0';
      local_68.Data4[2] = '\0';
      local_68.Data4[3] = '\0';
      local_68.Data4[4] = '\0';
      local_68.Data4[5] = '\0';
      local_68.Data4[6] = '\0';
      local_68.Data4[7] = '\0';
    }
    else {
      *(longlong *)local_78 = 0;
      *(longlong *)((longlong)local_78 + 8) = 0;
      *(undefined4 *)((longlong)local_78 + 8) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *(undefined ***)local_78 = std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
      *(longlong *)((longlong)local_78 + 0x10) = 0;
      *(longlong *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      *(undefined4 *)((longlong)local_78 + 0x18) = 0;
      *(longlong *)((longlong)local_78 + 0x20) = 0;
      *(longlong *)((longlong)local_78 + 0x28) = 0;
      *(undefined ***)((longlong)local_78 + 0x10) = ChuniChartEventTimeline::vftable;
      *(longlong *)((longlong)local_78 + 0x30) = 0;
      *(longlong *)((longlong)local_78 + 0x38) = 0;
      local_68.Data4 = local_78;
    }
    local_68._0_8_ = (longlong)local_68.Data4 + 0x10;
    lVar10 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar10 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)((longlong)local_68.Data4 + 0x18) = *(undefined4 *)(lVar10 + 0x418);
    *(undefined4 *)((longlong)local_68.Data4 + 0x34) =
         *(undefined4 *)(*(longlong *)(param_1 + 0x180) + 0x228);
    *(undefined4 *)((longlong)local_68.Data4 + 0x30) = 0;
    *(longlong *)((longlong)local_68.Data4 + 0x38) = 0x3ff0000000000000;
    FUN_140048310(*(undefined8 *)(param_1 + 0x180),&local_68);
    DAT_1404066d4 = 0;
    puVar8 = (undefined8 *)(param_1 + 0x198);
    *(undefined8 *)(param_1 + 0x1a8) = 0;
    if (7 < *(ulonglong *)(param_1 + 0x1b0)) {
      puVar8 = (undefined8 *)*puVar8;
    }
    *(undefined2 *)puVar8 = 0;
    *(undefined1 *)(param_1 + 0x1b8) = 1;
    *(undefined4 *)(param_1 + 0x1c0) = 0;
    *(undefined8 *)(param_1 + 0x1c8) = 0;
    if (*(longlong *)(param_1 + 0x1d0) != *(longlong *)(param_1 + 0x1d8)) {
      *(longlong *)(param_1 + 0x1d8) = *(longlong *)(param_1 + 0x1d0);
    }
    if (*(longlong *)(param_1 + 0x200) != *(longlong *)(param_1 + 0x208)) {
      FUN_140020260();
      *(undefined8 *)(param_1 + 0x208) = *(undefined8 *)(param_1 + 0x200);
    }
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 != (longlong *)0x0) {
      lVar10 = (**(code **)(*plVar7 + 0xe8))(plVar7);
      if (lVar10 != 0) {
        CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
        CMFCToolBarComboBoxButton::SelectItemAll(0x802e,(longlong)DAT_1404066d4);
      }
    }
    auVar4 = local_68.Data4;
    if (local_68.Data4 != (uchar  [8])0x0) {
      LOCK();
      plVar7 = (longlong *)((longlong)local_68.Data4 + 8);
      iVar3 = *(int *)plVar7;
      *(int *)plVar7 = *(int *)plVar7 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (*(code *)**(undefined8 **)local_68.Data4)(local_68.Data4);
        LOCK();
        piVar1 = (int *)((longlong)auVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*(longlong *)auVar4 + 8))(auVar4);
        }
      }
    }
    plVar7 = plStack_50;
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_50 + 1;
      lVar10 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    plVar7 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_30 + 1;
      lVar10 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plStack_30)(plStack_30);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    uVar6 = 1;
  }
  return uVar6;
}


=== CMFCToolBarComboBoxButton::SelectItemAll <- FUN_1400e3060 1400e3060

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e3060(longlong param_1,ulonglong param_2,short param_3)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  longlong lVar5;
  ulonglong uVar6;
  char cVar7;
  SHORT SVar8;
  uint uVar9;
  longlong *plVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong lVar13;
  int *piVar14;
  undefined8 uVar15;
  int iVar16;
  uint uVar17;
  int iVar18;
  int iVar19;
  float fVar20;
  undefined1 auStack_138 [32];
  int local_118;
  undefined4 local_110;
  undefined1 local_108;
  int local_f8 [20];
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  int local_70;
  undefined1 local_68 [20];
  int local_54;
  longlong local_48;
  longlong *plStack_40;
  tagPOINT local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  uVar6 = param_2 >> 2;
  SVar8 = GetKeyState(9);
  iVar19 = (int)param_3 + *(int *)(param_1 + 0x3e0);
  *(int *)(param_1 + 0x3e0) = iVar19;
  if ((((param_2 >> 3 & 1) == 0) && ((uVar6 & 1) == 0)) && (-1 < SVar8)) {
    local_a8 = 0;
    uStack_a0 = 0;
    local_98 = 0;
    uStack_90 = 0;
    local_88 = 0;
    uStack_80 = 0;
    lVar11 = 0;
    local_78 = 0;
    local_70 = 0;
    lVar13 = *(longlong *)(param_1 + 0x110);
    if (((lVar13 != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
       (cVar7 = FUN_14001b080(param_1 + 0x108,lVar13,&local_a8), cVar7 != '\0')) {
      iVar16 = 2;
      if (*(longlong *)(param_1 + 0x128) == 0) {
        iVar18 = 1;
      }
      else {
        iVar2 = *(int *)(lVar13 + 0x48);
        if (iVar2 == 1) {
          iVar18 = 2;
        }
        else if (iVar2 == 2) {
          iVar18 = 3;
        }
        else if (iVar2 == 3) {
          iVar18 = 4;
        }
        else if (iVar2 == 4) {
          iVar18 = 5;
        }
        else if (iVar2 == 5) {
          iVar18 = 10;
        }
        else if (iVar2 == 6) {
          iVar18 = 0x14;
        }
        else if (iVar2 == 7) {
          iVar18 = 0x28;
        }
        else if (iVar2 == 8) {
          iVar18 = 0x50;
        }
        else {
          iVar18 = 1;
          if (8 < iVar2) {
            iVar18 = 0xa0;
          }
        }
      }
      iVar18 = (iVar19 * 4) / iVar18;
      if ((*(longlong *)(param_1 + 0x110) == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
        iVar16 = 1;
      }
      else {
        iVar2 = *(int *)(*(longlong *)(param_1 + 0x110) + 0x48);
        if (iVar2 != 1) {
          if (iVar2 == 2) {
            iVar16 = 3;
          }
          else if (iVar2 == 3) {
            iVar16 = 4;
          }
          else if (iVar2 == 4) {
            iVar16 = 5;
          }
          else if (iVar2 == 5) {
            iVar16 = 10;
          }
          else if (iVar2 == 6) {
            iVar16 = 0x14;
          }
          else if (iVar2 == 7) {
            iVar16 = 0x28;
          }
          else if (iVar2 == 8) {
            iVar16 = 0x50;
          }
          else {
            iVar16 = 1;
            if (8 < iVar2) {
              iVar16 = 0xa0;
            }
          }
        }
      }
      iVar16 = iVar16 * iVar18;
      *(int *)(param_1 + 0x3e0) = iVar19 - ((int)(iVar16 + (iVar16 >> 0x1f & 3U)) >> 2);
      iVar18 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) + iVar18;
      if (iVar18 < 1) {
        iVar18 = 0;
      }
      *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) = iVar18;
      FUN_1400f576c(param_1);
      plVar10 = (longlong *)FUN_14010423c();
      if (plVar10 != (longlong *)0x0) {
        lVar11 = (**(code **)(*plVar10 + 0xe8))(plVar10);
      }
      (**(code **)(*(longlong *)(lVar11 + 0x7d20) + 0x748))();
      FUN_1400dd3a0(param_1);
      return 1;
    }
LAB_1400e37b7:
    uVar15 = 1;
  }
  else {
    iVar16 = -iVar19;
    if (-iVar19 < 0) {
      iVar16 = iVar19;
    }
    if (0x77 < iVar16) {
      lVar13 = 0;
      uVar17 = 0;
      *(undefined4 *)(param_1 + 0x3e0) = 0;
      if ((param_2 >> 3 & 1) == 0) {
        if ((uVar6 & 1) == 0) {
          if (SVar8 < 0) {
            local_f8[0] = 0x8019;
            local_f8[1] = 0x801a;
            local_f8[2] = 0x801b;
            local_f8[3] = 0x801d;
            local_f8[4] = 0x801e;
            local_f8[5] = 0x801c;
            local_f8[6] = 0x801f;
            local_f8[7] = 0x8020;
            local_f8[8] = 0x8021;
            local_f8[9] = 0x8022;
            local_f8[10] = 0x8023;
            local_f8[0xb] = 0x8025;
            local_f8[0xc] = 0x8026;
            local_f8[0xd] = 0x8027;
            local_f8[0xe] = 0x8028;
            local_f8[0xf] = 0x8029;
            local_f8[0x10] = 0x802a;
            local_f8[0x11] = 0x802b;
            local_f8[0x12] = 0x8104;
            uVar9 = 0;
            piVar14 = local_f8;
            do {
              if (DAT_1404066c8 == *piVar14) {
                uVar17 = uVar9;
                break;
              }
              uVar9 = uVar9 + 1;
              piVar14 = piVar14 + 1;
            } while (uVar9 < 0x13);
            lVar13 = 0x14;
            if (0 < iVar19) {
              lVar13 = 0x12;
            }
            DAT_1404066c8 = local_f8[(ulonglong)(lVar13 + (int)uVar17) % 0x13];
            return 1;
          }
        }
        else if (-1 < SVar8) {
          piVar14 = &DAT_1403f2698;
          if (iVar19 < 1) {
            do {
              iVar19 = *piVar14;
              if (*piVar14 < DAT_1404066d0) goto LAB_1400e382b;
              piVar14 = piVar14 + 1;
            } while (piVar14 != &DAT_1403f26d4);
            iVar19 = DAT_1403f26d0;
LAB_1400e382b:
            DAT_1404066d0 = iVar19;
          }
          else {
            iVar19 = DAT_1403f2698;
            do {
              iVar16 = *piVar14;
              if (iVar16 <= DAT_1404066d0) break;
              piVar14 = piVar14 + 1;
              iVar19 = iVar16;
            } while (piVar14 != &DAT_1403f26d4);
            DAT_1404066d0 = iVar19;
          }
          plVar10 = (longlong *)FUN_14010423c();
          if (plVar10 != (longlong *)0x0) {
            (**(code **)(*plVar10 + 0xe8))(plVar10);
          }
          CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
          CMFCToolBarComboBoxButton::SelectItemAll(0x802e,(longlong)DAT_1404066d4);
          return 1;
        }
      }
      else if (((uVar6 & 1) == 0) && (-1 < SVar8)) {
        local_48 = 0;
        plStack_40 = (longlong *)0x0;
        if ((undefined8 *)**(longlong **)(param_1 + 0xf8) == (undefined8 *)0x0) {
LAB_1400e352e:
          plVar10 = plStack_40;
LAB_1400e3532:
          local_a8 = 0;
          uStack_a0 = 0;
          local_98 = 0;
          uStack_90 = 0;
          local_88 = 0;
          uStack_80 = 0;
          local_78 = 0;
          local_70 = 0;
          lVar11 = param_1 + 0x108;
          if (((*(longlong *)(param_1 + 0x110) != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
             (cVar7 = FUN_14001b080(lVar11,*(longlong *)(param_1 + 0x110),&local_a8), cVar7 != '\0')
             ) {
            GetCursorPos(&local_38);
            ScreenToClient(*(HWND *)(param_1 + 0x40),&local_38);
            FUN_140010460(lVar11,local_68,(int)((float)local_38.x * *(float *)(param_1 + 0x3d8)),
                          (int)((float)local_38.y * *(float *)(param_1 + 0x3dc)));
            lVar3 = *(longlong *)(param_1 + 0xf8);
            fVar20 = ((float)local_38.y * *(float *)(param_1 + 0x3dc) -
                     (float)*(int *)(lVar3 + 0x24)) / (0.0 - (float)*(int *)(lVar3 + 0x24));
            iVar16 = *(int *)(lVar3 + 0x48);
            iVar18 = -1;
            if (0 < iVar19) {
              iVar18 = 1;
            }
            iVar18 = iVar18 + iVar16;
            iVar19 = 0;
            if (0 < iVar18) {
              iVar19 = iVar18;
            }
            iVar18 = 9;
            if (iVar19 < 9) {
              iVar18 = iVar19;
            }
            *(int *)(lVar3 + 0x48) = iVar18;
            lVar3 = *(longlong *)(param_1 + 0xf8);
            if (*(int *)(lVar3 + 0x48) != iVar16) {
              lVar5 = *(longlong *)(param_1 + 0x110);
              if (((lVar5 != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
                 ((cVar7 = FUN_14001b080(lVar11,lVar5,&local_a8), cVar7 != '\0' &&
                  ((0.0 <= fVar20 && (fVar20 <= DAT_140398620)))))) {
                if (*(longlong *)(param_1 + 0x128) == 0) {
                  iVar19 = 1;
                }
                else {
                  iVar16 = *(int *)(lVar5 + 0x48);
                  if (iVar16 == 1) {
                    iVar19 = 2;
                  }
                  else if (iVar16 == 2) {
                    iVar19 = 3;
                  }
                  else if (iVar16 == 3) {
                    iVar19 = 4;
                  }
                  else if (iVar16 == 4) {
                    iVar19 = 5;
                  }
                  else if (iVar16 == 5) {
                    iVar19 = 10;
                  }
                  else if (iVar16 == 6) {
                    iVar19 = 0x14;
                  }
                  else if (iVar16 == 7) {
                    iVar19 = 0x28;
                  }
                  else if (iVar16 == 8) {
                    iVar19 = 0x50;
                  }
                  else {
                    iVar19 = 1;
                    if (8 < iVar16) {
                      iVar19 = 0xa0;
                    }
                  }
                }
                *(int *)(lVar3 + 0x40) =
                     (int)((double)((float)local_54 - (float)local_70 * fVar20) +
                          DAT_140398720 / (double)iVar19);
              }
              FUN_1400f576c(param_1);
              plVar12 = (longlong *)FUN_14010423c();
              if (plVar12 != (longlong *)0x0) {
                lVar13 = (**(code **)(*plVar12 + 0xe8))(plVar12);
              }
              (**(code **)(*(longlong *)(lVar13 + 0x7d20) + 0x748))();
            }
          }
        }
        else {
          iVar16 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 0xf8))();
          if (iVar16 == 2) {
            lVar3 = **(longlong **)(param_1 + 0xf8);
            local_118 = 0;
            lVar11 = FUN_1402cebe8(*(undefined8 *)(lVar3 + 0x58),0,
                                   &ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniNote::RTTI_Type_Descriptor);
            if (lVar11 == 0) {
              plVar10 = (longlong *)0x0;
              lVar11 = 0;
            }
            else {
              if (*(longlong *)(lVar3 + 0x60) != 0) {
                LOCK();
                piVar14 = (int *)(*(longlong *)(lVar3 + 0x60) + 8);
                *piVar14 = *piVar14 + 1;
                UNLOCK();
              }
              plVar10 = *(longlong **)(lVar3 + 0x60);
            }
            local_48 = lVar11;
            plStack_40 = plVar10;
          }
          else {
            iVar16 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 0xf8))();
            puVar4 = *(undefined8 **)(param_1 + 0xf8);
            if (iVar16 == 3) {
              local_118 = 0;
              lVar11 = FUN_1402cebe8(*puVar4,0,&MargreteViewMouseAction::RTTI_Type_Descriptor,
                                     &MargreteViewMouseActionInsertNote::RTTI_Type_Descriptor);
              if (lVar11 == 0) {
                plVar12 = (longlong *)0x0;
                lVar11 = 0;
              }
              else {
                if (puVar4[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(puVar4[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)puVar4[1];
              }
            }
            else {
              iVar16 = (*(code *)**(undefined8 **)*puVar4)();
              if (iVar16 != 4) goto LAB_1400e352e;
              puVar4 = *(undefined8 **)(param_1 + 0xf8);
              local_118 = 0;
              lVar11 = FUN_1402cebe8(*puVar4,0,&MargreteViewMouseAction::RTTI_Type_Descriptor,
                                     &MargreteViewMouseActionInsertLongChild::RTTI_Type_Descriptor);
              if (lVar11 == 0) {
                plVar12 = (longlong *)0x0;
                lVar11 = 0;
              }
              else {
                if (puVar4[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(puVar4[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)puVar4[1];
              }
            }
            if (*(longlong *)(lVar11 + 0x88) != 0) {
              LOCK();
              piVar14 = (int *)(*(longlong *)(lVar11 + 0x88) + 8);
              *piVar14 = *piVar14 + 1;
              UNLOCK();
            }
            plVar10 = *(longlong **)(lVar11 + 0x88);
            lVar11 = *(longlong *)(lVar11 + 0x80);
            local_48 = lVar11;
            plStack_40 = plVar10;
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar1 = plVar12 + 1;
              lVar3 = *plVar1;
              *(int *)plVar1 = (int)*plVar1 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar14 = (int *)((longlong)plVar12 + 0xc);
                iVar16 = *piVar14;
                *piVar14 = *piVar14 + -1;
                UNLOCK();
                if (iVar16 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
          }
          if (lVar11 == 0) goto LAB_1400e3532;
          local_118 = -1;
          if (0 < iVar19) {
            local_118 = 1;
          }
          local_118 = local_118 + *(int *)(lVar11 + 0x3c);
          iVar19 = 0x10 - local_118;
          if (*(int *)(lVar11 + 0x38) <= 0x10 - local_118) {
            iVar19 = *(int *)(lVar11 + 0x38);
          }
          if (((DAT_1404066da == '\0') || ((*(int *)(lVar11 + 0x24) - 6U & 0xfffffffb) != 0)) ||
             (*(int *)(lVar11 + 0x28) != 1)) {
            local_108 = 1;
          }
          else {
            local_108 = 0;
          }
          local_110 = 0xff000000;
          FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),&local_48,iVar19,0xff000000);
          lVar13 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
          if (*(longlong *)(lVar13 + 0x30) - *(longlong *)(lVar13 + 0x28) >> 4 != 0) {
            FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
          }
          plVar10 = plStack_40;
        }
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          plVar12 = plVar10 + 1;
          lVar13 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar13 == 1) {
            (**(code **)*plVar10)(plVar10);
            LOCK();
            piVar14 = (int *)((longlong)plVar10 + 0xc);
            iVar19 = *piVar14;
            *piVar14 = *piVar14 + -1;
            UNLOCK();
            if (iVar19 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        goto LAB_1400e37b7;
      }
    }
    uVar15 = FUN_1400f5620(param_1);
  }
  return uVar15;
}


=== CMFCToolBarComboBoxButton::SelectItemAll <- FUN_1400e9fc0 1400e9fc0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e9fc0(void)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  __uint64 _Var5;
  longlong lVar6;
  undefined1 auStack_3d8 [48];
  undefined **local_3a8 [40];
  undefined **local_268 [3];
  undefined1 local_250 [24];
  undefined1 local_238;
  undefined8 local_230;
  undefined8 local_228;
  undefined8 uStack_220;
  undefined1 local_218;
  undefined8 local_210;
  longlong *local_208;
  int local_200;
  int local_1fc;
  undefined **local_1f8 [29];
  undefined1 local_110;
  undefined **local_108 [29];
  undefined1 local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_3d8;
  _Var5 = CMFCToolBarComboBoxButton::GetItemDataAll(0x802d,-1);
  if (_Var5 == 0) {
    FUN_1402d2e00(local_3a8,0,0x390);
    FUN_140102524(local_3a8,0x13f,0);
    local_238 = 1;
    local_230 = 0;
    local_228 = 0;
    uStack_220 = 0;
    local_218 = 1;
    local_210 = 0;
    local_208 = (longlong *)0x0;
    local_3a8[0] = CDialogCustomSnapTick::vftable;
    local_200 = 1;
    local_1fc = 4;
    CWnd::CWnd((CWnd *)local_1f8);
    local_1f8[0] = CDarkComboBox::vftable;
    local_110 = 0;
    CWnd::CWnd((CWnd *)local_108);
    local_108[0] = CDarkComboBox::vftable;
    local_20 = 0;
    lVar6 = FUN_1400ff748(local_3a8);
    if (lVar6 == 1) {
      DAT_1404066d0 = (local_200 * 0x780) / local_1fc;
    }
    CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
    local_3a8[0] = CDialogCustomSnapTick::vftable;
    local_108[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_108);
    local_1f8[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_1f8);
    plVar4 = local_208;
    if (local_208 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_208 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*local_208)(local_208);
        LOCK();
        piVar2 = (int *)((longlong)plVar4 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    FUN_1400053a0(&local_230);
    FUN_1401019cc(local_250);
    local_268[0] = CBrush::vftable;
    FUN_140006010(local_268);
    FUN_1400fefd0(local_3a8);
  }
  else {
    DAT_1404066d0 = (int)_Var5;
  }
  return;
}


=== CMFCToolBarComboBoxButton::GetItemDataAll <- FUN_1400ea1c0 1400ea1c0

void FUN_1400ea1c0(longlong *param_1)

{
  __uint64 _Var1;
  undefined8 uVar2;
  
  _Var1 = CMFCToolBarComboBoxButton::GetItemDataAll(0x802e,-1);
  DAT_1404066d4 = (undefined4)_Var1;
  uVar2 = (**(code **)(*param_1 + 0x2d8))(param_1);
  FUN_1401643b8(uVar2,0,0,0);
  return;
}



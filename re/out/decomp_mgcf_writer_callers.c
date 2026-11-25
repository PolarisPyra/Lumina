=== FUN_1400ced10 1400ced10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400ced10(undefined8 param_1,undefined8 *param_2,int param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined8 **ppuVar6;
  longlong *plVar7;
  char cVar8;
  BOOL BVar9;
  UINT uFormat;
  longlong *plVar10;
  longlong lVar11;
  HGLOBAL hMem;
  LPVOID pvVar12;
  longlong *plVar13;
  HWND hWndNewOwner;
  undefined8 ***pppuVar14;
  longlong *plVar15;
  ulonglong uVar16;
  longlong lVar17;
  ulonglong uVar18;
  uint uVar19;
  undefined8 uVar20;
  longlong *plVar21;
  undefined1 auStack_248 [32];
  undefined4 local_228;
  uint local_218;
  undefined8 local_210;
  longlong *local_208;
  longlong *plStack_200;
  longlong *local_1f8;
  int local_1f0;
  undefined8 local_1e8;
  longlong *plStack_1e0;
  undefined8 local_1d8;
  undefined8 ***local_1d0;
  longlong *plStack_1c8;
  ulonglong local_1c0;
  ulonglong local_1b8;
  longlong local_1b0;
  longlong *plStack_1a8;
  undefined **local_1a0;
  longlong lStack_198;
  longlong *local_190;
  undefined8 uStack_188;
  longlong local_180;
  longlong *plStack_178;
  longlong local_170;
  longlong *plStack_168;
  longlong local_160;
  longlong *plStack_158;
  undefined1 local_148 [16];
  undefined1 local_138 [32];
  longlong *local_118;
  longlong *local_110;
  longlong *local_f8;
  ulonglong *local_f0;
  int *local_e0;
  ulonglong local_c8;
  ulonglong local_c0;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_248;
  local_218 = 0;
  local_210 = (longlong *)((ulonglong)local_210 & 0xffffffff00000000);
  local_1b0 = 0;
  plStack_1a8 = (longlong *)0x0;
  local_1f0 = param_3;
  FUN_140034310(&local_1b0);
  local_210 = (longlong *)*param_2;
  plVar15 = (longlong *)param_2[1];
  uVar19 = 0;
  local_1f8 = plVar15;
  if (local_210 != plVar15) {
    do {
      plVar21 = local_210;
      plVar13 = (longlong *)0x0;
      local_180 = 0;
      plStack_178 = (longlong *)0x0;
      local_228 = 0;
      local_180 = FUN_1402cebe8(*local_210,0,&ChuniChartObject::RTTI_Type_Descriptor);
      plVar10 = plVar21 + 1;
      if (local_180 == 0) {
        local_180 = 0;
        plStack_178 = (longlong *)0x0;
      }
      else {
        if (*plVar10 != 0) {
          LOCK();
          piVar1 = (int *)(*plVar10 + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_178 = (longlong *)*plVar10;
      }
      plVar7 = plStack_178;
      if (local_180 == 0) {
        local_170 = 0;
        plStack_168 = (longlong *)0x0;
        local_228 = 0;
        local_170 = FUN_1402cebe8(*plVar21,0,&ChuniChartObject::RTTI_Type_Descriptor);
        lVar11 = local_1b0;
        if (local_170 == 0) {
          local_170 = 0;
          plStack_168 = (longlong *)0x0;
        }
        else {
          if (*plVar10 != 0) {
            LOCK();
            piVar1 = (int *)(*plVar10 + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plStack_168 = (longlong *)*plVar10;
        }
        plVar15 = plStack_168;
        lVar17 = local_170;
        if (local_170 == 0) {
          local_160 = 0;
          plStack_158 = (longlong *)0x0;
          local_228 = 0;
          local_160 = FUN_1402cebe8(*plVar21,0,&ChuniChartObject::RTTI_Type_Descriptor);
          lVar11 = local_1b0;
          if (local_160 == 0) {
            local_160 = 0;
            plStack_158 = (longlong *)0x0;
          }
          else {
            if (*plVar10 != 0) {
              LOCK();
              piVar1 = (int *)(*plVar10 + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plStack_158 = (longlong *)*plVar10;
          }
          plVar21 = plStack_158;
          lVar17 = local_160;
          if (local_160 == 0) {
            local_1d0 = (undefined8 ***)0x0;
            plStack_1c8 = (longlong *)0x0;
            local_228 = 0;
            local_1d0 = (undefined8 ***)
                        FUN_1402cebe8(*local_210,0,&ChuniChartObject::RTTI_Type_Descriptor);
            lVar11 = local_1b0;
            if (local_1d0 == (undefined8 ***)0x0) {
              local_1d0 = (undefined8 ***)0x0;
              plStack_1c8 = (longlong *)0x0;
            }
            else {
              if (*plVar10 != 0) {
                LOCK();
                piVar1 = (int *)(*plVar10 + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plStack_1c8 = (longlong *)*plVar10;
            }
            plVar10 = plStack_1c8;
            pppuVar14 = local_1d0;
            if (local_1d0 != (undefined8 ***)0x0) {
              plStack_200 = (longlong *)FUN_1400f3188(0x40);
              if (plStack_200 == (longlong *)0x0) {
                plStack_200 = (longlong *)0x0;
              }
              else {
                *plStack_200 = 0;
                plStack_200[1] = 0;
                *(undefined4 *)(plStack_200 + 1) = 1;
                *(undefined4 *)((longlong)plStack_200 + 0xc) = 1;
                *plStack_200 = (longlong)
                               std::_Ref_count_obj2<ChuniChartEventNoteSpeedModifier>::vftable;
                plStack_200[2] = (longlong)ChuniChartObject::vftable;
                *(undefined4 *)(plStack_200 + 3) = *(undefined4 *)(pppuVar14 + 1);
                plStack_200[4] = 0;
                plStack_200[5] = 0;
                if (pppuVar14[3] != (undefined8 **)0x0) {
                  plStack_200[4] = (longlong)pppuVar14[2];
                  ppuVar6 = pppuVar14[3];
                  plStack_200[5] = (longlong)ppuVar6;
                  LOCK();
                  piVar1 = (int *)((longlong)ppuVar6 + 0xc);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                plStack_200[2] = (longlong)ChuniChartEventNoteSpeedModifier::vftable;
                *(undefined4 *)(plStack_200 + 6) = *(undefined4 *)(pppuVar14 + 4);
                plStack_200[7] = (longlong)pppuVar14[5];
              }
              local_218 = local_218 | 0x10;
              local_208 = plStack_200 + 2;
              puVar5 = *(undefined8 **)(lVar11 + 0x390);
              if (puVar5 == *(undefined8 **)(lVar11 + 0x398)) {
                FUN_140075fc0(lVar11 + 0x388,puVar5,&local_208);
              }
              else {
                *puVar5 = local_208;
                puVar5[1] = plStack_200;
                local_208 = (longlong *)0x0;
                plStack_200 = (longlong *)0x0;
                *(longlong *)(lVar11 + 0x390) = *(longlong *)(lVar11 + 0x390) + 0x10;
              }
              plVar13 = plStack_200;
              if (plStack_200 != (longlong *)0x0) {
                LOCK();
                plVar2 = plStack_200 + 1;
                lVar11 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar11 == 1) {
                  (**(code **)*plStack_200)(plStack_200);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar13 + 0xc);
                  iVar3 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar3 == 1) {
                    (**(code **)(*plVar13 + 8))(plVar13);
                  }
                }
              }
            }
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar10 + 1;
              lVar11 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plVar10)(plVar10);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar3 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar3 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
          }
          else {
            plVar10 = (longlong *)FUN_1400f3188(0x40);
            if (plVar10 != (longlong *)0x0) {
              *plVar10 = 0;
              plVar10[1] = 0;
              *(undefined4 *)(plVar10 + 1) = 1;
              *(undefined4 *)((longlong)plVar10 + 0xc) = 1;
              *plVar10 = (longlong)std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
              plVar10[2] = (longlong)ChuniChartObject::vftable;
              *(undefined4 *)(plVar10 + 3) = *(undefined4 *)(lVar17 + 8);
              plVar10[4] = 0;
              plVar10[5] = 0;
              if (*(longlong *)(lVar17 + 0x18) != 0) {
                plVar10[4] = *(longlong *)(lVar17 + 0x10);
                lVar4 = *(longlong *)(lVar17 + 0x18);
                plVar10[5] = lVar4;
                LOCK();
                piVar1 = (int *)(lVar4 + 0xc);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plVar10[2] = (longlong)ChuniChartEventTimeline::vftable;
              *(undefined4 *)(plVar10 + 6) = *(undefined4 *)(lVar17 + 0x20);
              *(undefined4 *)((longlong)plVar10 + 0x34) = *(undefined4 *)(lVar17 + 0x24);
              plVar10[7] = *(longlong *)(lVar17 + 0x28);
              plVar13 = plVar10;
            }
            local_218 = local_218 | 8;
            local_208 = plVar13 + 2;
            puVar5 = *(undefined8 **)(lVar11 + 0x348);
            if (puVar5 == *(undefined8 **)(lVar11 + 0x350)) {
              plStack_200 = plVar13;
              FUN_140075fc0(lVar11 + 0x340,puVar5,&local_208);
            }
            else {
              *puVar5 = local_208;
              puVar5[1] = plVar13;
              local_208 = (longlong *)0x0;
              plStack_200 = (longlong *)0x0;
              *(longlong *)(lVar11 + 0x348) = *(longlong *)(lVar11 + 0x348) + 0x10;
            }
            plVar10 = plStack_200;
            if (plStack_200 != (longlong *)0x0) {
              LOCK();
              plVar13 = plStack_200 + 1;
              lVar11 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plStack_200)(plStack_200);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar3 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar3 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
          }
          if (plVar21 != (longlong *)0x0) {
            LOCK();
            plVar10 = plVar21 + 1;
            lVar11 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar21)(plVar21);
              LOCK();
              piVar1 = (int *)((longlong)plVar21 + 0xc);
              iVar3 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar21 + 8))(plVar21);
              }
            }
          }
          plVar21 = local_210;
        }
        else {
          local_210 = (longlong *)FUN_1400f3188(0x40);
          if (local_210 != (longlong *)0x0) {
            *local_210 = 0;
            local_210[1] = 0;
            *(undefined4 *)(local_210 + 1) = 1;
            *(undefined4 *)((longlong)local_210 + 0xc) = 1;
            *local_210 = (longlong)std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
            local_210[2] = (longlong)ChuniChartObject::vftable;
            *(undefined4 *)(local_210 + 3) = *(undefined4 *)(lVar17 + 8);
            local_210[4] = 0;
            local_210[5] = 0;
            if (*(longlong *)(lVar17 + 0x18) != 0) {
              local_210[4] = *(longlong *)(lVar17 + 0x10);
              lVar4 = *(longlong *)(lVar17 + 0x18);
              local_210[5] = lVar4;
              LOCK();
              piVar1 = (int *)(lVar4 + 0xc);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            local_210[2] = (longlong)ChuniChartEventBPMChange::vftable;
            *(undefined4 *)(local_210 + 6) = *(undefined4 *)(lVar17 + 0x20);
            local_210[7] = *(longlong *)(lVar17 + 0x28);
            plVar13 = local_210;
          }
          local_218 = local_218 | 4;
          local_208 = plVar13 + 2;
          puVar5 = *(undefined8 **)(lVar11 + 0x360);
          if (puVar5 == *(undefined8 **)(lVar11 + 0x368)) {
            plStack_200 = plVar13;
            FUN_140075fc0(lVar11 + 0x358,puVar5,&local_208);
          }
          else {
            *puVar5 = local_208;
            puVar5[1] = plVar13;
            local_208 = (longlong *)0x0;
            plStack_200 = (longlong *)0x0;
            *(longlong *)(lVar11 + 0x360) = *(longlong *)(lVar11 + 0x360) + 0x10;
          }
          plVar10 = plStack_200;
          if (plStack_200 != (longlong *)0x0) {
            LOCK();
            plVar13 = plStack_200 + 1;
            lVar11 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plStack_200)(plStack_200);
              LOCK();
              piVar1 = (int *)((longlong)plVar10 + 0xc);
              iVar3 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar10 + 8))(plVar10);
              }
            }
          }
        }
        if (plVar15 != (longlong *)0x0) {
          LOCK();
          plVar10 = plVar15 + 1;
          lVar11 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar15)(plVar15);
            LOCK();
            piVar1 = (int *)((longlong)plVar15 + 0xc);
            iVar3 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar15 + 8))(plVar15);
            }
          }
        }
        plVar15 = local_1f8;
      }
      else if ((*(longlong *)(local_180 + 0x78) == 0) ||
              (*(int *)(*(longlong *)(local_180 + 0x78) + 8) == 0)) {
        FUN_140047950(local_180,&local_1e8);
        FUN_140048150(local_1b0);
        plVar10 = plStack_1e0;
        if (plStack_1e0 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_1e0 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plStack_1e0)(plStack_1e0);
            LOCK();
            piVar1 = (int *)((longlong)plVar10 + 0xc);
            iVar3 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar7 + 1;
        lVar11 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar11 == 1) {
          (**(code **)*plVar7)(plVar7);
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
      local_210 = plVar21 + 2;
    } while (local_210 != plVar15);
    uVar19 = local_218;
    param_3 = local_1f0;
  }
  lVar11 = local_1b0;
  FUN_140048200(local_1b0,-param_3);
  FUN_1402d2e00(local_148,0,0xf8);
  FUN_140046310(local_148);
  plVar15 = plStack_1a8;
  if (plStack_1a8 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_1a8 + 1) = (int)plStack_1a8[1] + 1;
    UNLOCK();
  }
  local_1a0 = ChuniChartMgxcExporter::vftable;
  if (plStack_1a8 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_1a8 + 1) = (int)plStack_1a8[1] + 1;
    UNLOCK();
  }
  lStack_198 = lVar11;
  local_190 = plStack_1a8;
  uStack_188 = 0;
  if (plStack_1a8 != (longlong *)0x0) {
    LOCK();
    plVar10 = plStack_1a8 + 1;
    lVar11 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar11 == 1) {
      (**(code **)*plStack_1a8)(plStack_1a8);
      LOCK();
      piVar1 = (int *)((longlong)plVar15 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar15 + 8))(plVar15);
      }
    }
  }
  cVar8 = FUN_140056390(&local_1a0,local_148);
  if (cVar8 != '\0') {
    FUN_14007ce40(local_138,0);
    plStack_1c8 = (longlong *)0x0;
    local_1c0 = 0;
    local_1b8 = 7;
    local_1d0 = (undefined8 ***)0x0;
    local_210 = (longlong *)(CONCAT44(local_210._4_4_,uVar19) | 2);
    local_1e8 = 0;
    plStack_1e0 = (longlong *)0x0;
    local_1d8 = 0;
    if ((((byte)local_c0 & 0x22) == 2) || (uVar16 = *local_f0, uVar16 == 0)) {
      if (((local_c0 & 4) == 0) && (*local_f8 != 0)) {
        lVar11 = *local_118;
        lVar17 = ((longlong)*local_e0 * 2 - lVar11) + *local_f8 >> 1;
      }
      else {
        lVar17 = 0;
        lVar11 = 0;
      }
    }
    else {
      lVar11 = *local_110;
      if (uVar16 < local_c8) {
        uVar16 = local_c8;
      }
      lVar17 = (longlong)(uVar16 - lVar11) >> 1;
    }
    if (lVar11 != 0) {
      FUN_14000cf80(&local_1d0,lVar11,lVar17);
    }
    uVar16 = local_1c0;
    FUN_140002a40(&local_1d0);
    plVar10 = (longlong *)FUN_14010423c();
    if ((plVar10 == (longlong *)0x0) ||
       (lVar11 = (**(code **)(*plVar10 + 0xe8))(plVar10), lVar11 == 0)) {
      hWndNewOwner = (HWND)0x0;
    }
    else {
      hWndNewOwner = *(HWND *)(lVar11 + 0x40);
    }
    BVar9 = OpenClipboard(hWndNewOwner);
    if (BVar9 != 0) {
      EmptyClipboard();
      hMem = GlobalAlloc(0x2042,uVar16 * 2);
      if (hMem != (HGLOBAL)0x0) {
        pvVar12 = GlobalLock(hMem);
        if (pvVar12 != (LPVOID)0x0) {
          plStack_1c8 = (longlong *)0x0;
          local_1c0 = 0;
          local_1b8 = 7;
          local_1d0 = (undefined8 ***)0x0;
          local_210 = (longlong *)(CONCAT44(local_210._4_4_,uVar19) & 0xfffffffffffffffd | 0x41);
          local_1e8 = 0;
          plStack_1e0 = (longlong *)0x0;
          local_1d8 = 0;
          if ((((byte)local_c0 & 0x22) == 2) || (uVar18 = *local_f0, uVar18 == 0)) {
            if (((local_c0 & 4) == 0) && (*local_f8 != 0)) {
              lVar11 = *local_118;
              lVar17 = ((longlong)*local_e0 * 2 - lVar11) + *local_f8 >> 1;
            }
            else {
              lVar17 = 0;
              lVar11 = 0;
            }
          }
          else {
            lVar11 = *local_110;
            if (uVar18 < local_c8) {
              uVar18 = local_c8;
            }
            lVar17 = (longlong)(uVar18 - lVar11) >> 1;
          }
          if (lVar11 != 0) {
            FUN_14000cf80(&local_1d0,lVar11,lVar17);
          }
          if (local_1c0 < uVar16) {
            uVar16 = local_1c0;
          }
          pppuVar14 = &local_1d0;
          if (7 < local_1b8) {
            pppuVar14 = local_1d0;
          }
          FUN_1402d2760(pvVar12,pppuVar14,uVar16 * 2);
          FUN_140002a40(&local_1d0);
          GlobalUnlock(hMem);
          uFormat = RegisterClipboardFormatW(L"Margrete.ChuniChart.mgxc");
          SetClipboardData(uFormat,hMem);
          CloseClipboard();
          uVar20 = 1;
          goto LAB_1400cf5ef;
        }
        GlobalFree(hMem);
      }
      CloseClipboard();
    }
  }
  uVar20 = 0;
LAB_1400cf5ef:
  plVar10 = local_190;
  if (local_190 != (longlong *)0x0) {
    LOCK();
    plVar21 = local_190 + 1;
    lVar11 = *plVar21;
    *(int *)plVar21 = (int)*plVar21 + -1;
    UNLOCK();
    if ((int)lVar11 == 1) {
      (**(code **)*local_190)(local_190);
      LOCK();
      piVar1 = (int *)((longlong)plVar10 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar10 + 8))(plVar10);
      }
    }
  }
  FUN_140043bf0(local_148);
  if (plVar15 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar15 + 1;
    lVar11 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar11 == 1) {
      (**(code **)*plVar15)(plVar15);
      LOCK();
      piVar1 = (int *)((longlong)plVar15 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar15 + 8))(plVar15);
      }
    }
  }
  return uVar20;
}


=== FUN_140056750 140056750

void FUN_140056750(longlong param_1,int param_2,longlong *param_3)

{
  undefined8 *puVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  double dVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  undefined2 *puVar8;
  longlong *plVar9;
  undefined1 local_48 [48];
  
  dVar5 = DAT_1403986d0;
  if (param_3 == (longlong *)0x0) {
    param_3 = (longlong *)(*(longlong *)(param_1 + 8) + 0x328);
  }
  plVar9 = (longlong *)*param_3;
  plVar3 = (longlong *)param_3[1];
  if (plVar9 != plVar3) {
    do {
      lVar4 = *(longlong *)(param_1 + 0x18);
      puVar6 = (undefined8 *)FUN_140003e70(local_48,param_2,0x2e);
      puVar1 = puVar6 + 2;
      if (7 < (ulonglong)puVar6[3]) {
        puVar6 = (undefined8 *)*puVar6;
      }
      FUN_140059b10(lVar4 + 0x10,puVar6,*puVar1);
      FUN_140002a40(local_48);
      switch(*(undefined4 *)(*plVar9 + 0x24)) {
      case 1:
        puVar8 = &DAT_140351398;
        break;
      case 2:
        puVar8 = &DAT_14035139c;
        break;
      case 3:
        puVar8 = &DAT_1403513a0;
        break;
      case 4:
        puVar8 = &DAT_1403513a4;
        break;
      case 5:
        puVar8 = &DAT_1403513a8;
        break;
      case 6:
        puVar8 = &DAT_1403513ac;
        break;
      case 7:
        puVar8 = &DAT_1403513b0;
        break;
      case 8:
        puVar8 = &DAT_1403513b4;
        break;
      case 9:
        puVar8 = &DAT_140351438;
        break;
      case 10:
        puVar8 = &DAT_140348cbc;
        break;
      case 0xb:
        puVar8 = &DAT_1403513b8;
        break;
      default:
        puVar8 = (undefined2 *)&DAT_1403513bc;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      switch(*(undefined4 *)(*plVar9 + 0x28)) {
      case 1:
        puVar8 = &DAT_1403513c0;
        break;
      case 2:
        puVar8 = &DAT_1403513c8;
        break;
      case 3:
        puVar8 = &DAT_1403513d0;
        break;
      case 4:
        puVar8 = &DAT_1403513d8;
        break;
      case 5:
        puVar8 = &DAT_1403513e0;
        break;
      case 6:
        puVar8 = &DAT_1403513e8;
        break;
      default:
        puVar8 = (undefined2 *)&DAT_1403513f0;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      switch(*(undefined4 *)(*plVar9 + 0x2c)) {
      case 1:
        puVar8 = &DAT_1403513f4;
        break;
      case 2:
        puVar8 = &DAT_140348ce8;
        break;
      case 3:
        puVar8 = &DAT_140348d04;
        break;
      case 4:
        puVar8 = &DAT_140348cbc;
        break;
      case 5:
        puVar8 = &DAT_140348cd0;
        break;
      case 6:
        puVar8 = &DAT_140348cd4;
        break;
      case 7:
        puVar8 = &DAT_1403513f8;
        break;
      case 8:
        puVar8 = &DAT_140351400;
        break;
      case 9:
        puVar8 = &DAT_140351408;
        break;
      case 10:
        puVar8 = &DAT_140351410;
        break;
      case 0xb:
        puVar8 = &DAT_140348cc0;
        break;
      case 0xc:
        puVar8 = &DAT_140348cc8;
        break;
      case 0xd:
        puVar8 = &DAT_140348cd8;
        break;
      case 0xe:
        puVar8 = &DAT_140348ce0;
        break;
      default:
        puVar8 = (undefined2 *)&DAT_1403513f0;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      iVar2 = *(int *)(*plVar9 + 0x30);
      if (iVar2 == 1) {
        puVar8 = &DAT_140351418;
      }
      else if (iVar2 == 2) {
        puVar8 = &DAT_140351420;
      }
      else if (iVar2 == 4) {
        puVar8 = &DAT_140351428;
      }
      else if (iVar2 == 5) {
        puVar8 = &DAT_140351430;
      }
      else {
        puVar8 = (undefined2 *)&DAT_1403513f0;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      uVar7 = FUN_140056f10(*(longlong *)(param_1 + 0x18) + 0x10,*(undefined4 *)(*plVar9 + 0x4c));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x38));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x3c));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056cf0(uVar7,(double)*(int *)(*plVar9 + 0x40) / dVar5);
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x50));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x34));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x44));
      FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      FUN_140056750(param_1,param_2 + 1,*plVar9 + 0x58);
      plVar9 = plVar9 + 2;
    } while (plVar9 != plVar3);
  }
  return;
}


